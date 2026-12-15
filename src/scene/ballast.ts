import * as T from 'three'
import {mergeGeometries} from 'three/addons/utils/BufferGeometryUtils.js'
import {random,tint,type Batch,type ProfilePoint} from './geometry.ts'
import type {Surfaces} from './materials.ts'
import {railCentre} from './turnout.ts'

// A common PC sleeper and spring clip, based on the Korea National Railway
// track materials gallery (https://www.kr.or.kr/sub/info.do?m=05040301).
// The mould and wear are estimates, not a survey of individual sleepers.
const tiePitch=.625
// Jeongok to Yeoncheon, cab view at 8650 / 8810 / 8970 s in vVKWyFbRGKY.
// The pale shoulders fade into older stone south of Jeongok. This is a
// colour estimate, not the surveyed extent of a track renewal.
function paleStone(c:Batch['course'],d:number){
  if(c.line?.train.code!=='K1'||!c.stations?.length)return 0
  const st=c.stations[0].stop.code==='100-3'?c.stations[1]:
    c.stations.at(-1)?.stop.code==='100-3'?c.stations.at(-2):undefined
  return st?1-T.MathUtils.smoothstep((d-st.d)*c.dir,0,1800):0
}
function concreteMould(){
  // Retain box UVs and separate face normals, taper the sides, recess the
  // waist and leave flat seats either side of it for the rail pads.
  const shape=new T.BoxGeometry(1,1,1,8,1,1)
  const p=shape.attributes.position
  for(let i=0;i<p.count;i++){
    if(p.getY(i)<0)continue
    const x=p.getX(i),k=Math.round(Math.abs(x)*8)
    p.setXYZ(i,Math.sign(x)*[0,.12,.218,.402,.497][k],
      [.32,.32,.5,.5,.4][k],p.getZ(i)*(k<2?.72:.86))
  }
  shape.computeVertexNormals()
  return shape
}
export const concreteTie=concreteMould()
const flatBearer=new T.BoxGeometry()
// Cast-in cylindrical shoulder. The middle leg runs down the barrel, the
// heel seats on the concrete and the toe bears on a pale insulating block.
function clipSeat(){
  const shoulder=new T.BoxGeometry(1,1,1,4,1,1)
  const points=shoulder.attributes.position
  for(let i=0;i<points.count;i++){
    if(points.getY(i)>0)points.setY(i,.5-1.55*points.getX(i)**2)
  }
  shoulder.computeVertexNormals()
  shoulder.scale(.051,.05,.071).translate(.102,-.136,0)
  const toe=new T.BoxGeometry(.041,.015,.104).translate(.058,-.124,0)
  const assembly=mergeGeometries([shoulder,toe])
  const color=new T.BufferAttribute(new Float32Array(assembly.attributes.position.count*3),3)
  const iron=new T.Color(0x654331),insulator=new T.Color(0xd4c499)
  for(let i=0;i<color.count;i++){
    const c=i<points.count?iron:insulator
    color.setXYZ(i,c.r,c.g,c.b)
  }
  assembly.setAttribute('color',color)
  return assembly
}
const seat=clipSeat()
const loop=new T.CatmullRomCurve3([
  [.102,-.131,-.041],[.102,-.131,.043],[.128,-.118,.061],
  [.147,-.141,.027],[.146,-.151,.002],[.135,-.117,-.043],
  [.099,-.093,-.061],[.065,-.101,-.047],[.054,-.108,-.02],[.054,-.108,.028]
].map(p=>new T.Vector3(...p)))
const spring=new T.TubeGeometry(loop,16,.010,5)
const distantSpring=new T.TubeGeometry(loop,8,.010,3)

export function lineOneSleeper(b:Batch,d:number,x:number,extra:number,g:number){
  const roll=b.frame(d).roll*b.course.layoutSign(d),sin=Math.sin(roll),cos=Math.cos(roll)
  const seed=random(Math.imul(Math.round(d/tiePitch),8039081))
  const concrete=tint(0x978f83,.72+.26*seed()+.074*Math.cos(d*.34)+.17*paleStone(b.course,d))
  const flip=seed()<.5
  // A single flat bearer spans both roads while a turnout opens.
  b.place(extra?flatBearer:concreteTie,'sleeper',d,x+extra*.5*cos+.251*sin,
    extra*.5*sin-.251*cos,2.47+Math.abs(extra),.18,.26,concrete,flip?Math.PI:0,0,flip?-roll:roll)
  for(const side of [-1,1]){
    const centre=side*g
    b.box('rubber',d,x+centre*cos+.155*sin,centre*sin-.155*cos,
      .169,.012,.193,0x382e26,0,0,roll)
  }
}

// The thin loops disappear into the cast shoulders at a distance. Keep
// them in the same near-field LOD as the loose stones, out of shadow maps.
function springClips(b:Batch,a:number,z:number,axis:(d:number)=>number,layer:T.LOD,player:boolean){
  const start=Math.ceil(a/tiePitch),end=Math.ceil((z-1e-5)/tiePitch)
  if(end<=start)return
  const g=railCentre(b.course.line.train.gauge),part=new T.Object3D()
  const clips=new T.InstancedMesh(player?spring:distantSpring,b.kit.material('base'),(end-start)*4)
  const seats=new T.InstancedMesh(seat,b.kit.material('base',true),clips.count)
  seats.instanceMatrix=clips.instanceMatrix
  let n=0
  for(let i=start;i<end;i++){
    const d=i*tiePitch,p=b.frame(d),sign=b.course.layoutSign(d),seed=random(Math.imul(i,73191))
    const position=axis(d)
    if(!player&&Math.abs(position)<2.47)continue
    for(const centre of [-g,g]){
      part.position.copy(b.coord(d,position+centre*Math.cos(p.roll),centre*sign*Math.sin(p.roll))).sub(layer.position)
      for(const clip of [-1,1]){
        // A half turn about the banked normal mirrors the opposite clip.
        part.rotation.set(0,p.yaw+(clip>0?0:Math.PI),clip*p.roll,'YXZ')
        part.updateMatrix()
        clips.setMatrixAt(n,part.matrix)
        const green=seed()<.15+.49*paleStone(b.course,d)
        seats.setColorAt(n,tint(0xffffff,.44+seed()*.38))
        clips.setColorAt(n++,tint(green?0x385341:0x674533,.61+seed()*.51))
      }
    }
  }
  clips.count=seats.count=n
  clips.receiveShadow=seats.receiveShadow=true
  clips.add(seats)
  layer.levels[0].object.add(clips)
  layer.addEventListener('removed',()=>{clips.dispose();seats.dispose()})
}

// Seamless crushed stone. The nearest two jittered cell centres describe
// an angular grain and its joints. All lengths below are in texture pixels.
export function ballast(kit:Surfaces){
  const key='ballast'
  if(kit.has(key))return key
  const size=512,grid=32,pitch=size/grid,seed=random(7361)
  const cells=Array.from({length:grid*grid},()=>({
    x:seed(),y:seed(),tone:83+seed()*63+seed()*37,rust:seed()**6,angle:seed()*6.28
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
    const shade=(c.tone+(seed()-.5)*43)*(1+.13*ny-.08*nx)*(.55+.45*edge)
    pixels[i]=Math.min(255,shade*(1+c.rust*.19))
    pixels[i+1]=Math.min(255,shade*(.98-c.rust*.13))
    pixels[i+2]=Math.min(255,shade*(.98-c.rust*.3))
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
const stone=new T.OctahedronGeometry(1,0),crushed=new T.IcosahedronGeometry(1,0)
// Keep UVs local even 100 km into a run. At a reset the shader has
// completed exactly 25 texture repeats and 166 sleeper intervals.
const weatherPeriod=166*tiePitch,tile=weatherPeriod/25
const half=bedProfile.slice(1,10).reduce((n,p,i)=>n+Math.hypot(p[0]-bedProfile[i][0],p[1]-bedProfile[i][1]),0)
function trackStone(kit:Surfaces){
  const key='track-ballast'
  if(kit.has(key))return key
  const loader=new T.TextureLoader()
  const texture=(label:string)=>{
    const t=kit.keep(loader.load('./materials/gravel_floor_02_'+label+'.jpg'))
    t.wrapS=t.wrapT=T.RepeatWrapping
    t.anisotropy=label==='Diffuse'?8:4
    return t
  }
  const map=texture('Diffuse')
  map.colorSpace=T.SRGBColorSpace
  kit.set(key,new T.MeshStandardMaterial({map,normalMap:texture('nor_gl'),
    normalScale:new T.Vector2(.96,.96),roughness:.94}))
  const material=kit.material(key,true)
  material.customProgramCacheKey=()=> 'seoul-ballast'
  material.onBeforeCompile=shader=>{
    // Offset both existing maps together in the vertex stage. The physical
    // coordinates for pad shadows stay independent of the texture warp.
    const metres='varying vec2 vBedMetres;\n'
    shader.vertexShader=metres+shader.vertexShader.replace('#include <uv_vertex>',`
      #include <uv_vertex>
      vBedMetres=uv*${tile};
      vec2 drift=.16*sin(position.xz*.19+position.zx*.11)
        +.08*cos(position.zx*.31-position.xz*.17);
      vMapUv+=drift;
      vNormalMapUv+=drift;
    `)
    shader.fragmentShader=metres+shader.fragmentShader.replace('#include <map_fragment>',`
      #include <map_fragment>
      vec2 metre=vBedMetres;
      float across=abs(metre.x-${half.toFixed(5)});
      float grain=sampledDiffuseColor.g;
      float railDistance=abs(across-.751);
      float stain=1.-smoothstep(.035,.34,railDistance+.14*(grain-.3));
      float tie=abs(fract(metre.y/${tiePitch}+.5)-.5)*${tiePitch};
      float shadow=(1.-smoothstep(.095,.165,tie))*(1.-smoothstep(1.21,1.31,across));
      float foot=1.-smoothstep(.026,.13,railDistance);
      vec3 tint=mix(vec3(.99,1.,1.05),vec3(.96,.67,.50),stain);
      float phase=metre.y*${2*Math.PI/weatherPeriod};
      float weathering=.99+.073*sin(phase*10.+across*2.1)+.057*cos(phase*4.-metre.x*5.);
      diffuseColor.rgb=(diffuseColor.rgb*.98+.011)*tint*weathering*(1.-.47*shadow)*(1.-.32*foot);
    `).replace('#include <roughnessmap_fragment>',`
      #include <roughnessmap_fragment>
      roughnessFactor-=.19*smoothstep(.12,.63,grain);
    `).replace('#include <normal_fragment_maps>',`
      // WeatherEffects reduces roughness only on exposed, rain-wet faces
      // at this hook. Keep dry stone, platform cover and snow unchanged.
      float dryStone=roughnessFactor;
      #include <normal_fragment_maps>
      float sheen=max(dryStone-roughnessFactor,0.)*smoothstep(.10,.44,grain);
      roughnessFactor=max(.2,roughnessFactor-.31*sheen);
      normal=normalize(mix(normal,nonPerturbedNormal,.52*sheen));
    `)
  }
  return key
}

function surfaceHeight(x:number){
  for(let i=10;i<bedProfile.length;i++){
    const [right,y]=bedProfile[i]
    if(x>right)continue
    const [left,h]=bedProfile[i-1]
    return h+(y-h)*(x-left)/(right-left)
  }
  return bedProfile.at(-1)![1]
}

// A sparse layer of angular fragments breaks the straight edge of the
// textured shoulder. All fragments in a streamed batch share one mesh.
export function trackBed(b:Batch,a:number,z:number,axis:(d:number)=>number,player:boolean,dim:number){
  const c=b.course
  const origin=Math.floor(a/weatherPeriod)*weatherPeriod
  const pale=paleStone(c,(a+z)/2)
  // The Gyeongin four-track section (vVKWyFbRGKY, 2155–2405 s) has a
  // common dusty grey-brown fill. Reserve lighter stone for the north.
  const tone=new T.Color(0xa99f92).lerp(new T.Color(0xc3bfb8),pale)
  const profile=pale?bedProfile.map<ProfilePoint>(([x,y,k=1])=>
    [x,y,k*(1+pale*(.08+.30*T.MathUtils.smoothstep(Math.abs(x),.87,1.31)))]):bedProfile
  b.sweep(trackStone(b.kit),a,z,profile,tone,tile,1.65,axis,()=>dim,true,undefined,origin)
  const detail=c.line?.train.gauge>0
  if(!player&&!detail)return
  const start=Math.floor(a/tiePitch),end=Math.ceil(z/tiePitch)
  if(start===end)return
  // Nearby parallel roads retain the same stone palette and rail hardware.
  // Only the number of loose fragments and viewing distance change.
  const dense=player&&detail
  const [count,inCrib,betweenRails]=dense?[24,14,8]:[9,5,3]
  const layer=new T.LOD(),rock=new T.Object3D()
  layer.position.copy(b.coord((a+z)/2,axis((a+z)/2),0))
  b.group.add(layer)
  const chips=new T.InstancedMesh(dense?crushed:stone,b.kit.material('base'),(end-start)*count)
  layer.addLevel(chips,0)
  layer.addLevel(new T.Group(),player?82:54,.1)
  layer.addEventListener('removed',()=>chips.dispose())
  chips.receiveShadow=true
  if(detail)springClips(b,a,z,axis,layer,player)
  let index=0
  for(let i=start;i<end;i++){
    const seed=random(Math.imul(i,3176891)),centre=i*tiePitch
    for(let j=0;j<count;j++){
      const side=seed()<.5?-1:1
      const crib=j<inCrib
      const x=side*(j<betweenRails?seed()*.57:crib?.91+seed()*.31:1.27+seed()*.36)
      const d=centre+(crib?.163+seed()*.299:seed()*tiePitch)
      // Approximate the 22.4–63 mm grading in KRCS A015 07. Bias the
      // visible layer towards mid-sized chips, with part of each buried.
      const radius=.0112+.0101*(seed()+seed())
      const color=seed()<.16?0x796454:seed()<.43?0x908e89:0x635e58
      const light=dim*(.77+seed()*.57)*(1+pale*.48)
      rock.rotation.set(seed()*.7,seed()*Math.PI,seed()*.8)
      if(d<a||d>=z)continue
      const position=axis(d)
      if(!player&&Math.abs(position)<2.47)continue
      const roll=b.frame(d).roll*c.layoutSign(d),sin=Math.sin(roll),cos=Math.cos(roll)
      const y=surfaceHeight(Math.abs(x))-radius*.23
      rock.position.copy(b.coord(d,position+x*cos-y*sin,y*cos+x*sin)).sub(layer.position)
      rock.scale.set(radius,radius*.72,radius*.86)
      rock.updateMatrix()
      chips.setMatrixAt(index,rock.matrix)
      chips.setColorAt(index++,tint(color,light))
    }
  }
  chips.count=index
}
