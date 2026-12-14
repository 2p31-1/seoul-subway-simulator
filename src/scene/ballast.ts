import * as T from 'three'
import {random,tint,type Batch,type ProfilePoint} from './geometry.ts'
import type {Surfaces} from './materials.ts'

// Seamless crushed stone. The nearest two jittered cell centres describe
// an angular grain and its joints. All lengths below are in texture pixels.
export function ballast(kit:Surfaces){
  const key='ballast'
  if(kit.has(key))return key
  const size=512,grid=32,pitch=size/grid,seed=random(7361)
  const cells=Array.from({length:grid*grid},()=>({
    x:seed(),y:seed(),tone:77+seed()*89+seed()*51,rust:seed()**4,angle:seed()*6.28
  }))
  const pixels=new Uint8Array(size*size*4),normals=new Uint8Array(size*size*4)
  for(let y=0;y<size;y++)for(let x=0;x<size;x++){
    const a=x/pitch,b=y/pitch,i=(y*size+x)*4
    let closest=Infinity,next=Infinity,c=cells[0],dx=0,dy=0
    for(let r=Math.floor(b)-1;r<=b+1;r++)for(let q=Math.floor(a)-1;q<=a+1;q++){
      const point=cells[((r+grid)%grid)*grid+(q+grid)%grid]
      const u=a-q-point.x,v=b-r-point.y,rr=u*u+v*v
      if(rr<closest){next=closest;closest=rr;c=point;dx=u;dy=v}
      else if(rr<next)next=rr
    }
    const edge=Math.min(1,(next-closest)*5)
    const facet=Math.floor((Math.atan2(dy,dx)+c.angle)*.83)/.83-c.angle
    const nx=Math.cos(facet),ny=Math.sin(facet)
    const shade=(c.tone+(seed()-.5)*53)*(1+.17*ny-.1*nx)*(.39+.61*edge)
    pixels[i]=Math.min(255,shade*(1+c.rust*.19))
    pixels[i+1]=Math.min(255,shade*(.98-c.rust*.13))
    pixels[i+2]=Math.min(255,shade*(.94-c.rust*.3))
    normals[i]=128+nx*68;normals[i+1]=128+ny*68;normals[i+2]=228
    normals[i+3]=pixels[i+3]=255
  }
  function texture(bytes:Uint8Array){
    const t=kit.keep(new T.DataTexture(bytes,size,size))
    t.wrapS=t.wrapT=T.RepeatWrapping
    t.minFilter=T.LinearMipMapLinearFilter;t.magFilter=T.LinearFilter
    t.generateMipmaps=true;t.anisotropy=8;t.needsUpdate=true
    return t
  }
  const map=texture(pixels)
  map.colorSpace=T.SRGBColorSpace
  return kit.set(key,new T.MeshStandardMaterial({map,normalMap:texture(normals),roughness:.94}))
}

// Main track, in metres. The grain size is independent of the rail batch
// length. Darken the ballast next to sleeper ends and under the rail feet,
// leaving the less contaminated stone on the shoulders a little lighter.
const bedProfile:ProfilePoint[]=[
  [-1.93,-.414,.46],[-1.67,-.343,.84],[-1.43,-.233,1.08],[-1.26,-.206,1.12],
  [-1.08,-.209,.94],[-.89,-.219,.78],[-.75,-.236,.54],[-.59,-.217,.77],
  [-.36,-.213,.95],[0,-.21,.89],[.36,-.213,.95],[.59,-.217,.77],
  [.75,-.236,.54],[.89,-.219,.78],[1.08,-.209,.94],[1.26,-.206,1.12],
  [1.43,-.233,1.08],[1.67,-.343,.84],[1.93,-.414,.46]
]
const stone=new T.OctahedronGeometry(1,0)
const tile=7.25
const half=bedProfile.slice(1,10).reduce((n,p,i)=>n+Math.hypot(p[0]-bedProfile[i][0],p[1]-bedProfile[i][1]),0)
function trackStone(kit:Surfaces){
  const key='track-ballast'
  if(kit.has(key))return key
  const loader=new T.TextureLoader()
  const texture=(label:string)=>{
    const t=kit.keep(loader.load('/materials/gravel_floor_02_'+label+'.jpg'))
    t.wrapS=t.wrapT=T.RepeatWrapping
    t.anisotropy=label==='Diffuse'?8:4
    return t
  }
  const map=texture('Diffuse')
  map.colorSpace=T.SRGBColorSpace
  kit.set(key,new T.MeshStandardMaterial({map,normalMap:texture('nor_gl'),
    normalScale:new T.Vector2(1.28,1.28),roughness:.94}))
  const material=kit.material(key,true)
  material.customProgramCacheKey=()=> 'seoul-ballast'
  material.onBeforeCompile=shader=>{
    shader.fragmentShader=shader.fragmentShader.replace('#include <map_fragment>',`
      #include <map_fragment>
      vec2 metre=vMapUv * ${tile};
      float across=abs(metre.x-${half.toFixed(5)});
      float stain=1.-smoothstep(.025,.30,abs(across-.752));
      float tie=abs(fract(metre.y/.625+.5)-.5)*.625;
      float shadow=(1.-smoothstep(.104,.201,tie))*(1.-smoothstep(1.21,1.30,across));
      vec3 tint=mix(vec3(.99,1.,1.04),vec3(.94,.66,.48),stain);
      float weathering=.91+.085*sin(metre.y*.63+across*2.1)+.06*cos(metre.y*.24-metre.x*5.);
      float grain=sampledDiffuseColor.g;
      diffuseColor.rgb*=tint*weathering*(1.-.64*shadow)*clamp(.46+grain*1.03,.45,1.38);
    `)
  }
  return key
}

// A sparse layer of angular fragments breaks the straight edge of the
// textured shoulder. All fragments in a streamed batch share one mesh.
export function trackBed(b:Batch,a:number,z:number,axis:(d:number)=>number,player:boolean,dim:number){
  const c=b.course
  b.sweep(trackStone(b.kit),a,z,bedProfile,0xc0b5a8,tile,1.65,axis,()=>dim,true)
  if(!player)return
  const start=Math.ceil(a/.625),end=Math.ceil(z/.625)
  if(start===end)return
  const count=9,layer=new T.LOD(),rock=new T.Object3D()
  const chips=new T.InstancedMesh(stone,b.kit.material('base'),(end-start)*count)
  layer.position.copy(b.coord((a+z)/2,0,0))
  layer.addLevel(chips,0)
  layer.addLevel(new T.Group(),82,.1)
  layer.addEventListener('removed',()=>chips.dispose())
  chips.receiveShadow=true
  b.group.add(layer)
  for(let i=start;i<end;i++){
    const seed=random(Math.imul(i,3176891)),centre=i*.625
    const p=b.frame(centre),roll=p.roll*c.layoutSign(centre)
    for(let j=0;j<count;j++){
      const side=seed()<.5?-1:1
      const x=j<2?(.14+seed()*.362)*side:(1.235+seed()*.392)*side
      const d=centre+(j<2?.17+seed()*.28:seed()*.57)
      const radius=.022+seed()*.026
      const level=-.21-Math.max(0,Math.abs(x)-1.27)*.315
      const y=level+x*Math.sin(roll)
      const color=seed()<.15?0x806756:seed()<.43?0xb8afa2:0x625d57
      rock.position.copy(b.coord(d,axis(d)+x,y)).sub(layer.position)
      rock.rotation.set(seed(),seed()*3.14,seed())
      rock.scale.set(radius*1.34,radius*.82,radius)
      rock.updateMatrix()
      const index=(i-start)*count+j
      chips.setMatrixAt(index,rock.matrix)
      chips.setColorAt(index,tint(color,dim*(.62+seed()*.75)))
    }
  }
}
