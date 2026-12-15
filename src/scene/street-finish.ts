import * as T from 'three'
import {random,type Batch} from './geometry.ts'
import {canvasMap,type Surfaces,type LightMode} from './materials.ts'

const decal=new T.PlaneGeometry(1,1)
export const marking=decal.clone().rotateX(-Math.PI/2)
const pools='Street lighting',panels='Street signage'
export const asphalt='Street paving',sidewalk='Sidewalk pavers'
const sheets=new WeakMap<Surfaces,SignSheet>()
const columns=8,rows=16

// Pool labels across streamed tiles. Store the atlas origin in instanceColor
// instead of constructing a separate material, texture and draw per sign.
class SignSheet{
  private slots=new Map<string,{n:number,refs:number}>()
  private free=Array.from({length:columns*rows},(_,i)=>columns*rows-1-i)
  private ctx:CanvasRenderingContext2D
  private map:T.CanvasTexture
  constructor(kit:Surfaces){
    this.map=kit.keep(canvasMap(columns*256,rows*64,()=>{}))
    this.ctx=this.map.image.getContext('2d')!
    const mat=new T.MeshStandardMaterial({map:this.map,roughness:.52,emissiveMap:this.map,emissive:0xffffff,emissiveIntensity:.12,alphaTest:.46})
    mat.customProgramCacheKey=()=>panels
    mat.onBeforeCompile=shader=>{
      shader.vertexShader=shader.vertexShader.replace('#include <uv_vertex>',`
        #include <uv_vertex>
        vMapUv=instanceColor.rg+(.026+.948*uv)/vec2(8.,16.);
        vEmissiveMapUv=vMapUv;
      `).replace('#include <color_vertex>','vColor=vec4(1.);')
    }
    kit.set(panels,mat)
  }
  acquire(key:string){
    const old=this.slots.get(key)
    if(old){old.refs++;return old.n}
    const n=this.free.pop()
    if(n===undefined)return -1
    const [type,name,latin]=key.split('|')
    this.slots.set(key,{n,refs:1})
    const c=this.ctx
    c.save();c.translate(n%columns*256,Math.floor(n/columns)*64)
    c.textAlign='center'
    const fill=(color:string)=>{c.fillStyle=color;c.fillRect(0,0,256,64)}
    const text=(value:string,x:number,y:number,size:number,width:number)=>{
      c.font='bold '+size+'px Seoul,sans-serif';c.fillText(value,x,y,width)
    }
    if(type==='limit'||type==='bus'){
      c.clearRect(0,0,256,64)
      c.fillStyle='#f1f0e5'
      if(type==='limit'){
        text(name,128,49,48,165)
        c.strokeStyle='#f1f0e5';c.lineWidth=2.7
        c.beginPath();c.ellipse(128,32,111,28,0,0,Math.PI*2);c.stroke()
      }else text('버스전용',128,51,49,225)
    }else if(type==='speed'){
      c.scale(4,1)
      fill('#34363a')
      c.fillStyle='#c52923';c.beginPath();c.arc(32,32,31,0,7);c.fill()
      c.fillStyle='#f7f7ef';c.beginPath();c.arc(32,32,26,0,7);c.fill()
      c.fillStyle='#131922';text(name,32,44,34,45)
    }else{
      const green=type==='overhead'
      fill(green?'#006b52':'#1453a5')
      c.lineWidth=2;c.strokeStyle='#e9f6ef'
      c.beginPath();c.roundRect(6,3,244,58,6);c.stroke()
      c.fillStyle='#f9fff9'
      if(green)text('↑',29,48,44,36)
      text(name,green?144:128,latin?35:44,latin?32:36,green?198:227)
      if(latin)text(latin,green?144:128,55,17,green?196:226)
    }
    c.restore()
    this.map.needsUpdate=true
    return n
  }
  release(key:string){
    const slot=this.slots.get(key)
    if(!slot||--slot.refs>0)return
    this.slots.delete(key);this.free.push(slot.n)
  }
}
export class StreetSigns{
  private sheet:SignSheet
  private used=new Set<string>()
  constructor(kit:Surfaces){
    let sheet=sheets.get(kit)
    if(!sheet){sheet=new SignSheet(kit);sheets.set(kit,sheet)}
    this.sheet=sheet
  }
  private color(key:string){
    const n=this.sheet.acquire(key)
    if(n<0)return
    if(this.used.has(key))this.sheet.release(key)
    else this.used.add(key)
    return new T.Color(n%columns/columns,1-(1+Math.floor(n/columns))/rows,1)
  }
  surface(b:Batch,key:string,mat:T.Matrix4){
    const color=this.color(key)
    if(color)b.add(marking,panels,mat,color)
  }
  post(b:Batch,key:string,p:T.Vector3,yaw:number,w:number,h:number){
    const color=this.color(key)
    if(!color)return
    const mat=new T.Matrix4().makeRotationY(yaw)
    mat.scale(new T.Vector3(w,h,1))
    b.block('base',p.x,p.y,p.z,w+.045,h+.04,.085,0x61686a,yaw)
    mat.setPosition(p.x+.049*Math.sin(yaw),p.y,p.z+.049*Math.cos(yaw))
    b.add(decal,panels,mat,color)
  }
  dispose(){for(const key of this.used)this.sheet.release(key);this.used.clear()}
}

export function streetMaterials(kit:Surfaces){
  if(kit.has(asphalt))return
  const rng=random(37001)
  for(const kind of [asphalt,sidewalk]){
    const tile=kind===sidewalk
    const map=kit.keep(canvasMap(512,512,c=>{
      c.fillStyle=tile?'#565458':'#515053';c.fillRect(0,0,512,512)
      if(tile){
        for(let i=0;i<16;i++)for(let j=0;j<8;j++){
          c.fillStyle=i===0||i===15?'#7a7b75':['#adaba5','#aeaca6','#a4a29d','#b9b5af'][rng()*4|0]
          c.fillRect(i*32,j*64,31,63)
          c.fillStyle='#faf5e720';c.fillRect(i*32,j*64,1,63)
        }
      }else{
        for(let i=0;i<48;i++){
          c.fillStyle=rng()<.5?'#12161808':'#cdd6db05'
          c.beginPath();c.ellipse(rng()*512,rng()*512,10+rng()*72,5+rng()*46,0,0,Math.PI*2);c.fill()
        }
      }
      if(!tile){
        // Weathered joints and fine asphalt aggregate form one repeating
        // map. Keep the repairs low-contrast at the train's viewing range.
        for(let n=0;n<9;n++){
          let x=rng()*512,y=rng()*512
          c.beginPath();c.moveTo(x,y)
          const direction=rng()*6.28
          for(let k=0;k<23;k++){
            x+=Math.cos(direction)*4+rng()*6-3
            y+=Math.sin(direction)*4+rng()*6-3
            c.lineTo(x,y)
          }
          c.strokeStyle='#25272a24';c.lineWidth=1+rng()*2.7;c.stroke()
        }
      }
      const pixels=c.getImageData(0,0,512,512)
      for(let i=0;i<pixels.data.length;i+=4){
        const n=(rng()+rng()-1)*(tile?11:27)
        for(let j=0;j<3;j++)pixels.data[i+j]+=n
      }
      c.putImageData(pixels,0,0)
    }))
    map.wrapS=map.wrapT=T.RepeatWrapping
    const mat=new T.MeshStandardMaterial({map,roughness:tile?.89:.81})
    mat.customProgramCacheKey=()=>kind
    mat.onBeforeCompile=shader=>{
      shader.vertexShader='varying vec2 roadGrain;\n'+shader.vertexShader.replace('#include <uv_vertex>',`
        #include <uv_vertex>
        vec3 localSize=vec3(length(instanceMatrix[0].xyz),length(instanceMatrix[1].xyz),length(instanceMatrix[2].xyz));
        float w=localSize.x-.62;
        roadGrain=vec2(position.x*localSize.x+w*.5,w/max(1.,floor(w/3.25+.5)));
        vMapUv=vec2(position.x+.5,position.z+.5)*localSize.xz/${tile?'3.2':'7.6'};
      `)
      if(!tile)shader.fragmentShader='varying vec2 roadGrain;\n'+shader.fragmentShader.replace('#include <map_fragment>',`
        #include <map_fragment>
        // Worn wheel paths and repairs following the actual lane pitch.
        float lateral=abs(fract(roadGrain.x/roadGrain.y)-.5)*roadGrain.y;
        float tracks=1.-smoothstep(.14,.52,abs(lateral-.836));
        float fine=fwidth(roadGrain.x);
        diffuseColor.rgb*=1.-.149*tracks*(1.-smoothstep(.2,1.3,fine))+.034*cos(vMapUv.x*16.);
      `)
    }
    kit.set(kind,mat)
  }
  const map=kit.keep(canvasMap(128,128,c=>{
    const g=c.createRadialGradient(64,64,0,64,64,64)
    g.addColorStop(0,'#fff3dd');g.addColorStop(.48,'#ffeac184');g.addColorStop(1,'#f1d69f00')
    c.fillStyle=g;c.fillRect(0,0,128,128)
  }))
  kit.set(pools,new T.MeshBasicMaterial({map,transparent:true,opacity:0,blending:T.AdditiveBlending,depthWrite:false}))
}
export function streetLighting(kit:Surfaces,mode:LightMode){
  if(kit.has(pools)){
    const m=kit.material(pools)
    m.visible=mode!=='day'
    m.opacity=mode==='night'?.106:.047
  }
  if(kit.has(panels)){
    const m=kit.material(panels) as T.MeshStandardMaterial
    m.emissiveIntensity=mode==='night'?.38:mode==='dusk'?.26:.096
  }
}
// Headlamp pools share the time-of-day fade and radial falloff of the
// street luminaires. The material belongs to the route's surface kit.
export function roadLightMaterial(kit:Surfaces){
  streetMaterials(kit)
  return kit.material(pools)
}
export function lampPool(b:Batch,at:T.Vector3,rotation:T.Quaternion){
  b.add(marking,pools,new T.Matrix4().compose(at,rotation,new T.Vector3(10,1,14)),0xffffff)
}

// One footprint index for roadside planting, lamps, and building entrances.
// Its lifetime follows the 250 m street cells, including on line changes.
type Row=number[]
const roads=new WeakMap<Surfaces,Map<number,Set<Row>>>()
export function indexStreets(kit:Surfaces,rows:Row[],remove=false){
  let map=roads.get(kit)
  if(!map){map=new Map();roads.set(kit,map)}
  for(const row of rows){
    const [a,b,u,v,w]=row,r=w*.5+5
    for(let i=Math.floor((Math.min(a,u)-r)/40);i<=Math.floor((Math.max(a,u)+r)/40);i++){
      for(let j=Math.floor((Math.min(b,v)-r)/40);j<=Math.floor((Math.max(b,v)+r)/40);j++){
        const k=i*65536+j
        let bin=map.get(k)
        if(remove){
          bin?.delete(row)
          if(!bin?.size)map.delete(k)
        }else{
          if(!bin){bin=new Set();map.set(k,bin)}
          bin.add(row)
        }
      }
    }
  }
}
export function onStreet(kit:Surfaces,x:number,z:number,gap:number){
  const rows=roads.get(kit)?.get(Math.floor(x/40)*65536+Math.floor(z/40))
  if(!rows)return false
  for(const [a,b,c,d,w] of rows){
    const dx=c-a,dz=d-b
    const t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz)))
    if((x-a-t*dx)**2+(z-b-t*dz)**2<(w*.5+gap)**2)return true
  }
  return false
}
