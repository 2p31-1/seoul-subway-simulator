import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import * as T from 'three'
import {mix,smoothstep} from '../lines.ts'
import {cheongdamRoofEnd} from './bridges.ts'
import {canvasMap} from './materials.ts'
import {ttukseom} from './ttukseom.ts'

// OSM 1042090896. The six lanes swing west by Jayang station and east
// before the subway enters the south portal. Keep the road centre lines
// from seoul-streets, including their actual curves and traffic.
export function cheongdamRoad(c:Course,row:number[],x:number,z:number,ground:number){
  if(c.line.code!=='K7'||!row[5]||!row[8]||row[6]!==3||row[4]!==10)return
  if(x<7350||x>7910||z<3650||z>5220)return
  const water=c.track.water?.[0]
  if(!water)return
  const north=c.dir===1?water[0]:water[1]
  const d=north+c.dir*(z-c.frame(north).z)/.94
  // Use an estimated vertical separation above the actual rail profile.
  // Blend the approaches back into the DEM outside the shared structure.
  const level=c.frame(d).y+8.85
  const blend=z<3950?smoothstep(7350,7750,x):1-smoothstep(4780,5220,z)
  return mix(ground,level,blend)
}

// The rail viaduct is shorter than the 1,211 m road bridge. Approximate
// the 660 m main section with eight spans, longest 90 m, and use shorter
// approach spans on the banks. All distances run south from Jayang.
const main=[160,235,325,410,490,570,655,745,820]
const middle=1.93
function screen(b:Batch){
  const key='Cheongdam wire mesh'
  if(b.kit.has(key))return key
  const size=64,rgba=new Uint8Array(size*size*4).fill(255)
  for(let i=0;i<size;i++)for(let j=0;j<size;j++){
    rgba[(i*size+j)*4+3]=((i+j)%32<2||(i-j+size)%32<2)?188:0
  }
  const map=b.kit.keep(new T.DataTexture(rgba,size,size))
  map.wrapS=map.wrapT=T.RepeatWrapping
  map.magFilter=T.LinearFilter
  map.minFilter=T.LinearMipmapLinearFilter
  map.generateMipmaps=true
  map.needsUpdate=true
  return b.kit.set(key,new T.MeshStandardMaterial({map,transparent:true,depthWrite:false,roughness:.83}))
}

// Jabeolle in Ttukseom Hangang Park. The centreline follows the middle
// of OSM footprint 275617366. Roof radii, windows and Y supports are
// estimates from the carriage view in UM_g4s36ukA, 16–28 s.
const gallery=new T.CatmullRomCurve3([
  [7799,3846],[7787,3880],[7764,3942],[7750,3980],[7741,3994],
  [7721,4003],[7705,3999],[7691,3984],[7690,3967],[7695,3952]
].map(([x,z])=>new T.Vector3(x,0,z)))
function section(t:number){
  const p=gallery.getPointAt(t),v=gallery.getTangentAt(t)
  const wide=smoothstep(.4,.76,t),cap=Math.sqrt(Math.max(0,1-Math.max(0,1-t/.018)**2))
  p.y=24.3-2.1*t
  return {p,normal:new T.Vector3(v.z,0,-v.x),w:(4.4+3.8*wide-.88*smoothstep(.9,1,t))*cap,h:(3.6+3.72*wide)*cap}
}
let shell:T.BufferGeometry|undefined
const collar=new T.RingGeometry(.8,1,56)
const glazing=new T.CircleGeometry(.82,56)
const vestibule=new T.CylinderGeometry(.8,.8,1,44,1,true).rotateX(Math.PI/2)
const rib=new T.TorusGeometry(.783,.016,5,44)

// The park end is an open cross section with a recessed dark window and
// a flight of stairs beneath it. Seoul photo 2013835, March 2025.
function galleryEntrance(b:Batch){
  const {p,normal,w,h}=section(1),out=gallery.getTangentAt(1)
  const point=(side:number,forward:number,level:number)=>{
    const v=p.clone().addScaledVector(normal,side).addScaledVector(out,forward)
    v.y=level
    return v
  }
  const heading=Math.atan2(out.x,out.z)
  const ring=new T.Matrix4().makeRotationY(heading).scale(new T.Vector3(w,h,1))
  b.add(collar,'base',ring.setPosition(p),0xe3ded2)
  const tunnel=ring.clone().scale(new T.Vector3(1,1,5.72))
  b.add(vestibule,'base',tunnel.setPosition(point(0,-2.86,p.y)),0x606864)
  b.add(glazing,'paint',ring.setPosition(point(0,-5.64,p.y)),0x4e6365)
  b.add(glazing,'glass',ring.setPosition(point(0,-.13,p.y)),0xccd9db)
  for(const t of [-.13,-2.75,-5.45]){
    b.add(rib,'base',ring.setPosition(point(0,t,p.y)),0xc1beb3)
  }
  const panel=(x:number,d:number,y:number,width:number,height:number,l:number,color:number)=>{
    const q=point(x,d,y)
    b.block('base',q.x,q.y,q.z,width,height,l,color,heading)
  }
  for(let n=-4;n<=4;n++){
    const a=n*.21
    panel(w*a*.78,-.09,p.y,.048,h*1.59*Math.sqrt(1-a*a),.1,0x455154)
  }
  const lit=b.kit.has('Street LEDs')?'Street LEDs':'dim'
  for(const s of [-1,1]){
    for(const t of [-1.42,-4.03]){
      const q=point(s*1.46,t,p.y+5.45)
      b.block(lit,q.x,q.y,q.z,.53,.14,1.07,0xdae9e5,heading)
    }
    panel(s*3.52,-4.61,p.y-2.65,.21,4.77,.32,0xdcded4)
    panel(s*3.6,-3.22,p.y-3.54,.11,.11,4.01,0x81898a)
  }
  panel(0,-2.85,p.y-4.77,7.23,.26,5.63,0xa59a88)
  for(let i=-6;i<=6;i++)panel(i*.54,-.2,p.y-3.81,.063,1.23,.1,0x566061)
  panel(0,-.2,p.y-3.22,7.18,.11,.16,0xadb0a7)
  panel(0,0,p.y-.48,w*1.62,.64,.46,0xd1cabb)
  panel(0,0,p.y-4.32,w*1.1,.98,.4,0x758387)
  const start=10.04,rise=.17,centre=5.8
  for(const [i,run,steps] of [[0,16,31],[31,2,23]]){
    const y=start+rise*i
    for(let j=0;j<steps;j++){
      const d=run-(j+.5)*.41
      panel(centre,d,y+rise*(j+1)-.29,3.69,.58,.43,0xb4b1a7)
    }
    for(const q of [centre-1.85,centre+1.85]){
      const foot=point(q,run,y),top=point(q,run-steps*.41,y+rise*steps)
      b.rod('cement',foot,top,.21,0xc3c3b8,.71)
      for(let j=0;j<=8;j++){
        const v=foot.clone().lerp(top,j/8)
        b.rod('base',v,v.clone().setY(v.y+1.07),.05,0x757a79)
      }
      for(const height of [.57,1.06])
        b.rod('steel',foot.clone().setY(foot.y+height),top.clone().setY(top.y+height),.057,0xb6b7b2)
    }
    panel(centre,run-steps*.41-.64,y+rise*steps-.27,3.69,.54,1.32,0xb2b2a7)
  }
  panel(centre,2.8,12.4,.69,5.42,1.19,0xa6a395)
  for(const q of [centre-1.85,centre+1.85]){
    panel(q,2.64,15.82,.16,1.21,1.36,0x969692)
    panel(q,-8.35,19.69,.12,1.18,2.3,0x73807c)
  }
}

// Seoul Metropolitan Government, J-Bug photographs 01, 03, 05 and 14.
// The bends have portholes and staggered roof lights, while the river
// side opens into a taller glazed terrace. Keep the cladding unlit.
function galleryPanels(ctx:CanvasRenderingContext2D,w:number,h:number,light:boolean){
  ctx.fillStyle=light?'#000':'#c4c5bf';ctx.fillRect(0,0,w,h)
  if(light){
    for(let i=4;i<11;i++){
      const x=(i+.5)*w/11
      const g=ctx.createRadialGradient(x,h*.5,0,x,h*.5,84)
      g.addColorStop(0,'#f6bc83');g.addColorStop(.5,'#a66c43');g.addColorStop(1,'#000')
      ctx.save();ctx.translate(x,h*.5);ctx.scale(1,.38);ctx.translate(-x,-h*.5)
      ctx.fillStyle=g;ctx.fillRect(x-84,h*.5-84,168,168);ctx.restore()
    }
  }else{
    ctx.fillStyle='#969992'
    for(let y=0;y<h;y+=4)ctx.fillRect(0,y,w,1)
    ctx.fillStyle='#5d615f'
    for(let x=0;x<w;x+=111)ctx.fillRect(x,0,1.8,h)
    // Raised longitudinal joint along the crown (both edges of the UV strip).
    ctx.fillRect(0,0,w,1.3);ctx.fillRect(0,h-1.3,w,1.3)
  }
  function pane(x:number,y:number,rx:number,ry:number){
    ctx.save();ctx.translate(x,y)
    ctx.beginPath();ctx.ellipse(0,0,rx,ry,0,0,Math.PI*2)
    if(!light){
      ctx.strokeStyle='#737573';ctx.lineWidth=4;ctx.stroke()
      ctx.strokeStyle='#eeece3';ctx.lineWidth=1.8;ctx.stroke()
    }
    ctx.clip()
    ctx.fillStyle=light?(rx<10?'#fffafa':'#405f64'):'#47636b'
    ctx.fillRect(-rx,-ry,2*rx,2*ry)
    if(rx>10){
      ctx.fillStyle=light?'#8faaa8':'#82979a'
      ctx.fillRect(-rx,-ry,2*rx,ry*.74)
      if(light){
        ctx.fillStyle='#ededda'
        for(let u=-rx+3;u<rx-7;u+=26)ctx.fillRect(u,-ry*.5,7,1.8)
      }
      ctx.fillStyle=light?'#1c272c':'#273335'
      for(let u=-rx;u<rx;u+=13)ctx.fillRect(u,-ry,1.7,2*ry)
      ctx.fillRect(-rx,-ry*.26,2*rx,1.9)
      if(rx>=48)for(let u=-rx;u<rx;u+=26){
        ctx.beginPath();ctx.moveTo(u,ry);ctx.lineTo(u+13,-ry*.26);ctx.lineTo(u+26,ry)
        ctx.lineWidth=1.5;ctx.strokeStyle='#293331';ctx.stroke()
      }
    }
    ctx.restore()
  }
  for(const y of [96,288]){
    for(let x=88;x<1080;x+=135){
      pane(x,y,26,15);pane(x+56,y-7,4.4,5.2)
    }
  }
  for(const [x,y,rx,ry] of [
    [1150,106,34,17],[1370,94,47,21],[1640,88,49,18],[1890,96,42,22],
    [1175,286,48,17],[1323,310,56,19],[terraceU,288,88,31],[1702,291,52,22],
    [1870,324,57,18],[2000,279,28,21]
  ])pane(x,y,rx,ry)
  for(const x of [1260,1378,1396,1806,1829,1944]){
    pane(x,271,4.9,4.8);pane(x-24,108,5.1,5.2)
  }
}
// Seoul landscape archive 05F01301Ba1000, 05F01306Ba4000 and
// 05F01310Ba2000. The south opening has a recessed glazed wall behind
// an outdoor deck, a deep crossbar and thin horizontal rails. Align the
// estimated ellipse with column 70 of the skin, facing away from the loop.
const terraceU=2048*70/96
function galleryTerrace(b:Batch){
  const floor=20.93
  const sections=Array.from({length:17},(_,i)=>section((66+i*.5)/96))
  const point=(step:number,offset:number,y:number)=>{
    const {p,normal,w}=sections[step+8]
    return p.clone().addScaledVector(normal,w+offset).setY(y)
  }
  for(let i=-7;i<=7;i++){
    b.rod('steel',point(i,-.18,floor),point(i,-.18,floor+1.14),.037,0xdeddd1)
    if(i===7)continue
    const a=point(i,-1.4,floor),z=point(i+1,-1.4,floor)
    const angle=Math.atan2(z.x-a.x,z.z-a.z)
    // Overlap neighbouring boards on the outside of the bend.
    b.block('base',(a.x+z.x)/2,floor-.11,(a.z+z.z)/2,2.72,.22,a.distanceTo(z)+.15,0x846d5b,angle)
    b.rod('paint',point(i,-.05,floor-.09),point(i+1,-.05,floor-.09),.119,0xe3dfcb)
    for(const rise of [.28,.56,.84,1.14])
      b.rod('steel',point(i,-.18,floor+rise),point(i+1,-.18,floor+rise),rise>1 ? .042 : .021,0xe3e2d8)
    b.rod('paint',point(i,.03,23.55),point(i+1,.03,23.55),.19,0xe7e3d4)
  }
  for(const s of [-1,1]){
    b.rod('paint',point(7*s,-.09,floor-.13),point(4*s,-.09,23.55),.145,0xe1ddcd)
    b.rod('paint',point(7*s,-.09,23.55),point(8*s,-.09,23.55),.19,0xe7e3d4)
  }
}
function jabeolle(b:Batch){
  const key='Ttukseom gallery'
  if(!b.kit.has(key)){
    const maps=(light:boolean)=>b.kit.keep(canvasMap(2048,384,(ctx,w,h)=>galleryPanels(ctx,w,h,light)))
    const material=new T.MeshStandardMaterial({map:maps(false),roughness:.57,metalness:.24})
    if(b.kit.has('Street LEDs')){
      material.emissive=b.kit.material('Street LEDs').color
      material.emissiveMap=maps(true)
      material.emissiveIntensity=.18
    }
    b.kit.set(key,material)
  }
  if(!shell){
    const points:number[]=[],uv:number[]=[],index:number[]=[]
    for(let i=0;i<=96;i++){
      const t=i/96,{p,normal,w,h}=section(t)
      for(let j=0;j<=24;j++){
        const a=j*Math.PI/12,k=points.length/3
        const r2=((2048*t-terraceU)/88)**2+((j-6)*16/31)**2
        const x=w*Math.sin(a)-2.17*(1-smoothstep(.45,1,r2))
        points.push(p.x+x*normal.x,p.y+h*Math.cos(a),p.z+x*normal.z)
        uv.push(t,j/24)
        if(i&&j)index.push(k-26,k-25,k,k-26,k,k-1)
      }
    }
    shell=new T.BufferGeometry()
    shell.setAttribute('position',new T.Float32BufferAttribute(points,3))
    shell.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
    shell.setIndex(index);shell.computeVertexNormals()
  }
  b.add(shell,key,new T.Matrix4(),0xffffff)
  galleryEntrance(b)
  galleryTerrace(b)
  // The park and station views (05F01305Ba5000, 05F01309Ba3000)
  // show the white forks spreading along the tube as well as across it.
  for(let i=0;i<11;i++){
    const t=(i+.5)/11,{p,normal,w,h}=section(t)
    const foot=new T.Vector3(p.x,p.y-h-3.18,p.z)
    b.rod('cement',new T.Vector3(p.x,5,p.z),foot,.83,0xbdbab1)
    for(const s of [-1,1]){
      const side=p.clone().addScaledVector(normal,w*s*.57)
      side.y-=h*.77
      const next=section(t+s*.019)
      next.p.y-=next.h-.27
      for(const top of [side,next.p]){
        const joint=foot.clone().lerp(top,.24)
        b.rod('cement',foot,joint,.47,0xbdbab1)
        b.rod('paint',joint,top,.35,0xe2e2d8)
      }
    }
  }
}

// Seoul's J-Bug night view, photograph 06. White wash up each V leg,
// amber down the exposed ends of the channel piers. Reuse the street
// lighting fade, with one gradient per finish instead of point lights.
function floodlit(b:Batch,leg:boolean){
  const key=leg?'Cheongdam V lighting':'Cheongdam pier lighting'
  if(!b.kit.has('Street LEDs'))return leg?'paint':'base'
  if(b.kit.has(key))return key
  const light=b.kit.material('Street LEDs')
  const map=b.kit.keep(canvasMap(16,96,(ctx,w,h)=>{
    const g=ctx.createLinearGradient(0,0,0,h)
    if(leg){
      g.addColorStop(0,'#f6a34c');g.addColorStop(.31,'#fdb667')
      g.addColorStop(.64,'#fae7bc');g.addColorStop(1,'#feffff')
    }else{
      g.addColorStop(0,'#ffb052');g.addColorStop(.39,'#a66a31');g.addColorStop(1,'#301e12')
    }
    ctx.fillStyle=g;ctx.fillRect(0,0,w,h)
  }))
  const mat=new T.MeshStandardMaterial({emissiveMap:map,emissive:0xffffff,roughness:.65})
  mat.onBeforeRender=()=>{mat.emissiveIntensity=Math.max(0,light.color.r-.6)*(leg?.42:.27)}
  return b.kit.set(key,mat)
}

export function cheongdamBridge(b:Batch,start:number,end:number){
  const c=b.course,north=c.dir===1?start:end,length=end-start
  const at=(m:number)=>north+c.dir*m
  const roof=cheongdamRoofEnd(c,{a:start,b:end})
  const covered=Math.abs(roof-north),lo=Math.min(north,roof),hi=Math.max(north,roof)
  const mesh=screen(b)
  jabeolle(b)
  ttukseom(b)
  const leg=floodlit(b,true),pier=floodlit(b,false)
  const led=b.kit.has('Street LEDs')?'Street LEDs':'dim'
  // Leave the independent railway portals clear beneath the road girders.
  // The curved upper carriageways themselves belong to the road tiles.
  b.sweep('paint',lo,hi,[[-5.6,7.21],[-5.6,6.84],[5.6,6.84],[5.6,7.21]],0x6c7470,2,3,()=>middle)
  // The OSM road midpoint lies 3.7–5.2 m west of the rail pair. Keep
  // the structural plate even when street fixtures and cars are hidden.
  const centre=(m:number)=>middle-c.dir*(3.7+1.5*smoothstep(300,800,m))
  const from=at(100),to=at(850)
  b.sweep('paint',Math.min(from,to),Math.max(from,to),
    [[-11.7,7.42],[-11.7,7],[11.7,7],[11.7,7.42]],0x5d706c,2,3,d=>centre(Math.abs(d-north)))
  for(const side of [-1,1]){
    const wall=middle+side*4.54
    const beam=middle+side*4.95
    b.sweep('paint',start,end,[[-.23,-1.94],[-.23,-.29],[.23,-.29],[.23,-1.94]],0x617671,2,2,()=>wall)
    b.sweep('steel',start,end,[[-.35,-2],[-.35,-1.88],[.35,-1.88],[.35,-2]],0x6b7975,2,2,()=>wall)
    b.sweep('paint',lo,hi,[[-.38,6.87],[-.38,6.1],[.38,6.1],[.38,6.87]],0x505e5f,2,3,()=>beam)
    b.sweep('steel',lo,hi,[[-.62,6.14],[-.62,5.88],[.62,5.88],[.62,6.14]],0x727f79,2,3,()=>beam)
    // Short mesh panels leave the river visible from the passenger seats.
    // See UM_g4s36ukA at 4–12 s. Existing cable trays are in way.ts.
    b.sweep(mesh,start,end,[[0,.61],[0,1.36]],0x464b47,.2,2,()=>wall)
    b.sweep('steel',start,end,[[-.032,1.33],[-.032,1.4],[.032,1.4],[.032,1.33]],0x5f6662,1,2,()=>wall)
    for(let m=0;m<length;m+=2.56)b.box('steel',at(m),wall,.99,.081,.83,.094,0x454f4b)
  }
  const stations=[0,40,80,120,...main,862,covered,(covered+length)/2,length]
  for(const [i,m] of stations.entries()){
    const d=at(m),base=5.7-b.frame(d).y
    const river=m>=main[0]&&m<=main[main.length-1]
    const w=river?12.8:11.5
    b.box('cement',d,middle,-2.56,w,1.32,4.1,0xaaa497)
    if(river){
      b.box('column',d,middle,(base-2.42)/2,11.2,-base-3.42,3.47,0xaca795)
      for(const s of [-1,1]){
        b.box(pier,d,middle+s*5.603,(base-2.42)/2,.041,-base-3.42,3.46,0xaca795)
        b.box(led,d,middle+s*6.28,-2.17,.32,.17,1.64,0xffb052)
      }
      b.box('cement',d,middle,base-.2,12.5,2.6,4.86,0x737069)
      b.box('cement',d,middle,base,12.6,.68,4.94,0x534f45)
    }else{
      for(const s of [-1,1])b.pole('column',d,middle+s*3,(base-3)/2,1.14,-base-3,0xa5a196)
    }
    if(m>covered)continue
    // The channel piers split into splayed V legs. Use straight supports
    // at the park and portal, where the upper deck leaves the railway.
    for(const s of [-1,1]){
      const foot=middle+s*5.48
      b.box('cement',d,foot,-.52,1.54,3.1,3.39,0x928e83)
      if(river){
        for(const sign of [-1,1]){
          const top=at(m+sign*8.2)
          b.rod(leg,b.coord(d,foot,.21),b.coord(top,foot,6.48),.72,0x838f8a,1.38)
          b.box('steel',top,foot,6.61,1.74,.72,2.07,0x596865)
          b.box(led,d+sign*1.38,foot,.94,.67,.08,.22,0xf6d6a5)
        }
      }else b.box('column',d,foot,3.56,1.17,6.91,1.57,0xa7a59e)
    }
    if(i===0)continue
    const previous=stations[i-1],count=Math.round((m-previous)/5.4)
    for(let j=1;j<=count;j++){
      const n=mix(previous,m,j/count),p=at(n)
      const wide=n>100&&n<850
      const width=wide?22.4:12
      const x=wide?centre(n):middle
      // The railway beam tops out at 6.454 m. Keep the lower bridge
      // flange above it, including at coincident transverse frames.
      b.box('paint',p,x,6.81,width,.48,.33,0x566560)
      b.box('steel',p,x,6.54,width,.098,.59,0x627471)
    }
    if(river&&previous>=main[0]){
      const mid=at((previous+m)/2)
      for(const s of [-1,1]){
        const x=middle+s*5.16
        b.box('paint',mid,x,2.74,.49,7.88,.69,0x63746f)
        // Flanges face approaching trains and tuck into the end collars.
        for(const face of [-1,1])
          b.box('steel',mid+face*.38,x,2.76,.75,6.32,.1,0x84938d)
        for(const y of [-.74,6.27])b.box('steel',mid,x,y,.81,.82,1.28,0x445651)
      }
      b.box('paint',mid,middle,-1.37,11,.91,.83,0x596a67)
    }
  }
  // Only the last few metres are cut into the bank. Keep daylight over
  // the curved approach where the road has already turned east.
  for(const side of [-1,1]){
    const portal=at(length),tip=at(length-37)
    const shift=(d:number)=>middle+side*(4.93+Math.abs(d-portal)*.024)
    b.sweep('cement',Math.min(tip,portal),Math.max(tip,portal),
      [[-.19,-2.4],[-.19,.06],[.19,.06],[.19,-2.4]],0x908b81,2.5,1.5,shift)
    for(let n=0;n<18;n++){
      const d=at(length-1-2*n),h=1.16+5.28*smoothstep(0,17,17-n)
      b.box('cement',d,shift(d),h/2-.34,.42,h,2.09,0x938f85)
    }
  }
  return b.finish()
}
